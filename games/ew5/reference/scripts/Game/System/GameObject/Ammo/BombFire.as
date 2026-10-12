package Game.System.GameObject.Ammo
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class BombFire extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var bSys:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var casterClip:* = null;
      
      private var vx:Number = 0;
      
      private var vy:Number = 0;
      
      private var speed:Number = 10;
      
      private var friction:Number = 0.98;
      
      private var gravity:Number = 2;
      
      public function BombFire()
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
         this.gotoAndPlay(1);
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
         if(this.currentLabel == "standby")
         {
            if(this.y < 0 || this.y > this.bSys.bgMgr.getFloorY() || this.x > this.bSys.bgMgr.getRightBorder() + 200 || this.x < this.bSys.bgMgr.getLeftBorder() - 200)
            {
               this.gotoAndPlay("destroy");
               this.rotation = 0;
            }
            else
            {
               this.x += this.vx;
               this.y += this.vy;
               this.rotation = Math.atan2(this.vy,this.vx) * 180 / Math.PI;
               this.vx *= this.friction;
               this.vy += this.gravity;
            }
         }
         if(this.currentFrame == 7)
         {
            if(this.casterClip)
            {
               if(this.casterClip.setHitTest(this.casterClip,this.boxHit,3,1,"fly",0.7,2,1))
               {
                  if(this.vx > 0)
                  {
                     this.mGF.effectMgr.pierceEffect(this.x - 50 + Math.random() * 100,this.y - Math.random() * 50,1,1);
                  }
                  else
                  {
                     this.mGF.effectMgr.pierceEffect(this.x - 50 + Math.random() * 100,this.y - Math.random() * 50,1,-1);
                  }
                  this.mGF.soundMgr.playSoundEffect("hit_strike",0.6);
               }
            }
         }
         if(this.currentFrame == 5)
         {
            this.mGF.soundMgr.playSoundEffect("hit_explode",0.4);
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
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

