package Game.System.GameObject.Ammo
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class MagicThunder extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var _hit:int = 3;
      
      private var vx:Number = 10;
      
      private var friction:Number = 0.98;
      
      private var casterClip:* = null;
      
      public function MagicThunder()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         this.casterClip = null;
         trace("remove thunder");
      }
      
      public function init(param1:*, param2:*, param3:int = 0, param4:int = 0, param5:Number = 1) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.casterClip = param2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param3;
         this.y = param4;
         this.scaleX = this.scaleY = param5;
         this.gotoAndPlay(1);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.vx = 16;
         if(this.casterClip.getAlignment() == "enemy")
         {
            this.vx = -this.vx;
         }
         this.mGF.soundMgr.playSoundEffect("se_shock",0.5);
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
               this.stop();
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
            this.play();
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
               this.gotoAndPlay("destroy");
            }
         }
         if(this.currentLabel == "standby")
         {
            this.x += this.vx;
            this.vx *= this.friction;
            if(Math.abs(this.vx) < 1)
            {
               this.gotoAndPlay("destroy");
            }
            if(this.casterClip)
            {
               if(this.currentFrame == 8)
               {
                  if(this.casterClip.setHitTest(this.casterClip,this.boxHit,1,0.5,"stun",1,7,0))
                  {
                     if(this.casterClip.isFaceLeft())
                     {
                        this.mGF.effectMgr.crushEffect(this.x,this.y - 60,1,-1);
                     }
                     else
                     {
                        this.mGF.effectMgr.crushEffect(this.x,this.y - 60,1,1);
                     }
                     this.mGF.soundMgr.playSoundEffect("hit_strike",0.3);
                     this._hit = Math.max(this._hit - 1,0);
                     if(this._hit <= 0)
                     {
                        this.gotoAndPlay("destroy");
                     }
                  }
               }
            }
            else
            {
               this.gotoAndPlay("destroy");
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

