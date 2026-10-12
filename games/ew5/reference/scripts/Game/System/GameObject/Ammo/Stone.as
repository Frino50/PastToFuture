package Game.System.GameObject.Ammo
{
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.events.Event;
   
   public class Stone extends Sprite
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var bSys:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var _hit:int = 3;
      
      private var _hit_timer:int = 0;
      
      private var casterClip:* = null;
      
      private var vx:Number = 0;
      
      private var vy:Number = 0;
      
      private var vr:Number = 0;
      
      private var speed:Number = 10;
      
      private var friction:Number = 0.98;
      
      private var gravity:Number = 0.3;
      
      private var deflectArrow:Boolean = false;
      
      public function Stone()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.bSys = null;
         this.mGF = null;
         this.casterClip = null;
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:int = 0, param6:int = 0, param7:int = 0, param8:int = 8) : *
      {
         this.mGF = param1;
         this.bSys = param2;
         this.dispCont = this.mGF.contEFFECT;
         this.casterClip = param3;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param4;
         this.y = param5;
         var _loc9_:Number = param6 - param4;
         var _loc10_:Number = param7 - param5;
         this.speed = param8 + Math.abs(_loc9_ / 20);
         var _loc11_:Number = Math.atan2(_loc10_,_loc9_);
         this.vx = Math.cos(_loc11_) * this.speed;
         this.vy = Math.sin(_loc11_) * this.speed;
         if(this.vx > 0)
         {
            this.vr = 10 + Math.random() * 10;
         }
         else
         {
            this.vr = (10 + Math.random() * 10) * -1;
         }
         this.deflectArrow = false;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
         }
         return this._is_paused;
      }
      
      private function update() : *
      {
         if(this.casterClip)
         {
            if(this.casterClip.isKOED())
            {
               this.casterClip = null;
            }
         }
         if(this.deflectArrow)
         {
            if(this.y >= 470)
            {
               this.destroy();
               return;
            }
            this.vx *= this.friction;
            this.vy += this.gravity;
            this.vr *= this.friction;
            this.x += this.vx;
            this.y += this.vy;
            this.rotation += this.vr;
         }
         else
         {
            if(this.y < 0 || this.y > this.bSys.bgMgr.getFloorY() || this.x > this.bSys.bgMgr.getRightBorder() + 200 || this.x < this.bSys.bgMgr.getLeftBorder() - 200)
            {
               if(this.y > this.bSys.bgMgr.getFloorY())
               {
                  this.deflectArrow = true;
                  this.vr *= 1.5;
                  this.vy = -4 + Math.random() * -4;
                  this.vx = -2 + Math.random() * 4;
                  this.mGF.soundMgr.playSoundEffect("hit_strike4",0.3);
               }
               else
               {
                  this.destroy();
               }
               return;
            }
            this.x += this.vx;
            this.y += this.vy;
            this.rotation += this.vr;
            this.vx *= this.friction;
            this.vy += this.gravity;
            this.vr *= this.friction;
            this._hit_timer = Math.max(this._hit_timer - 1,0);
            if(this.casterClip)
            {
               if(this._hit_timer <= 0)
               {
                  if(this.casterClip.setHitTest(this.casterClip,this.boxHit,1,0.4,"stun",0.5,2,0))
                  {
                     if(this.vx > 0)
                     {
                        this.mGF.effectMgr.strikeEffect(this.x,this.y,1,1);
                     }
                     else
                     {
                        this.mGF.effectMgr.strikeEffect(this.x,this.y,1,-1);
                     }
                     this.mGF.soundMgr.playSoundEffect("hit_stab2",0.3);
                     this._hit = Math.max(this._hit - 1,0);
                     this._hit_timer = 12;
                     if(this._hit <= 0)
                     {
                        this.deflectArrow = true;
                        return;
                     }
                     this.vy = -4 + Math.random() * -4;
                     this.vx = -1 + Math.random() * 2;
                     this.mGF.soundMgr.playSoundEffect("hit_strike4",0.3);
                  }
               }
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
      }
   }
}

